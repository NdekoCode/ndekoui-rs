use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::BookOpenIcon;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::rating::{Rating, RatingSize, RatingStep, rating_text_of};

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-lg flex-col gap-1 rounded-2xl p-1";

const SHELF: &str = "bg-card hairline-ring ring-border flex min-h-72 flex-col rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

#[derive(Clone, Debug, PartialEq)]
struct Book {
    title: &'static str,
    author: &'static str,
    mine: f64,
}

fn book_of(title: &'static str, author: &'static str, mine: f64) -> Book {
    Book {
        title,
        author,
        mine,
    }
}

fn first_books() -> Vec<Book> {
    vec![
        book_of("The Weir Keeper", "Odile Brannt", 4.5),
        book_of("A Field of Lamps", "Tomas Rehn", 3.0),
        book_of("Winter Ledger", "Nadia Cole", 5.0),
        book_of("Small Machines", "Ivo Sandler", 0.0),
        book_of("The Ferry Year", "Lena Quist", 2.5),
    ]
}

fn ranked(books: &[Book], least: f64) -> Vec<Book> {
    let kept = books.iter().filter(|book| book.mine >= least);
    let mut shown: Vec<Book> = kept.cloned().collect();
    shown.sort_by(|first, second| second.mine.total_cmp(&first.mine));
    shown
}

fn filter_text_of(least: f64, count: usize) -> String {
    let books = count_of(count, "book", None);
    if least == 0.0 {
        return format!("{books}, any rating");
    }
    let stars = rating_text_of(least, 5);
    format!("{books} at {stars} or more")
}

fn with_mine(books: &mut [Book], title: &str, mine: f64) {
    let found = books.iter_mut().find(|book| book.title == title);
    if let Some(book) = found {
        book.mine = mine;
    }
}

#[component]
pub fn Rating03() -> impl IntoView {
    let books = RwSignal::new(first_books());
    let least = RwSignal::new(0.0_f64);
    let shown = Memo::new(move |_| books.with(|books| ranked(books, least.get())));
    let filter_text = move || filter_text_of(least.get(), shown.with(Vec::len));
    let row = move |book: Book| {
        let title = book.title;
        let mine = Memo::new(move |_| {
            let listed = books.get();
            let found = listed.into_iter().find(|book| book.title == title);
            found.map(|book| book.mine).unwrap_or_default()
        });
        view! {
            <li class="flex items-center gap-3 rounded-lg p-2 transition-opacity duration-150 starting:opacity-0">
                <MeshTile seed=title class="h-12 w-9 shrink-0 rounded-sm" />
                <div class="min-w-0 flex-1">
                    <p class="truncate text-[13px] font-medium">{title}</p>
                    <p class="text-muted-foreground truncate text-xs">{book.author}</p>
                </div>
                <div class="flex flex-col items-end gap-0.5">
                    <Rating
                        label=format!("Your rating of {title}")
                        step=RatingStep::Half
                        size=RatingSize::Sm
                        value=MaybeProp::derive(move || Some(mine.get()))
                        on_value_change=move |next: f64| {
                            books.update(|books| with_mine(books, title, next))
                        }
                    />
                    <span class="text-muted-foreground text-xs tabular-nums">
                        {move || rating_text_of(mine.get(), 5)}
                    </span>
                </div>
            </li>
        }
    };
    view! {
        <section aria-label="Reading shelf" class=FRAME>
            <div class="flex flex-wrap items-center justify-between gap-2 px-3 py-2">
                <p aria-live="polite" class="text-[13px] tabular-nums">
                    {filter_text}
                </p>
                <div class="flex items-center gap-2">
                    <span class="text-muted-foreground text-xs">"At least"</span>
                    <Rating
                        label="Lowest rating shown"
                        size=RatingSize::Sm
                        value=least
                        on_value_change=move |next: f64| least.set(next)
                    />
                </div>
            </div>
            <div class=SHELF>
                <Show when=move || shown.with(Vec::is_empty)>
                    <EmptyState
                        title="No book is rated that high"
                        description="Lower the filter, or rate a book again."
                        icon=|| view! { <BookOpenIcon /> }
                    >
                        <Button
                            variant=ButtonVariant::Outline
                            on_click=move |_: ev::MouseEvent| least.set(0.0)
                        >
                            "Show every book"
                        </Button>
                    </EmptyState>
                </Show>
                <ul>
                    <For each=move || shown.get() key=|book| book.title children=row />
                </ul>
            </div>
        </section>
    }
}
