use gpui::Role;
use ndekoui_gpui::icons::BookOpenIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::rating::{Rating, RatingSize, RatingStep, rating_text_of};

fn frame_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(32.0))
        .flex_col()
        .gap_1()
        .rounded(theme().radius_2xl)
        .p_1()
}

fn shelf_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .min_h_72()
        .flex_col()
        .rounded(theme().radius_xl)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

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

pub struct Rating03 {
    key: Key,
}

component!(Rating03);
ndekoui_gpui::default_new!(Rating03);

#[allow(dead_code)]
impl Rating03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Rating03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let books = use_signal(window, cx, first_books);
        let least = use_signal(window, cx, || 0.0_f64);
        let shown = ranked(&books.read(), least());
        let is_empty = shown.is_empty();
        let filter_text = filter_text_of(least(), shown.len());
        div()
            .look(frame_look())
            .role(Role::Region)
            .aria_label("Reading shelf")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .px_3()
                            .py_2(),
                    )
                    .child(
                        div()
                            .look(Look::new().text_size(px(13.0)).tabular())
                            .child(filter_text),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("At least"),
                            )
                            .child(
                                Rating::new()
                                    .label("Lowest rating shown")
                                    .size(RatingSize::Sm)
                                    .value(least())
                                    .on_value_change({
                                        let least = least.clone();
                                        move |next: f64| least.set(next)
                                    }),
                            ),
                    ),
            )
            .child(
                div()
                    .look(shelf_look())
                    .when(is_empty, |parent| {
                        parent.child(
                            EmptyState::new()
                                .title("No book is rated that high")
                                .description("Lower the filter, or rate a book again.")
                                .icon(BookOpenIcon::new().into_any_element())
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Outline)
                                        .on_click(move |_| least.set(0.0))
                                        .child("Show every book"),
                                ),
                        )
                    })
                    .child(div().look(Look::new()).role(Role::List).children(
                        shown.into_iter().map(|book| {
                            div()
                                .id(book.title)
                                .look(
                                    Look::new()
                                        .flex()
                                        .items_center()
                                        .gap_3()
                                        .rounded(theme().radius_lg)
                                        .p_2()
                                        .transition(Moves::OPACITY, 150, Curve::Default)
                                        .starting(|look| look.opacity(0.0)),
                                )
                                .child(
                                    MeshTile::new()
                                        .look(
                                            Look::new()
                                                .h_12()
                                                .w_9()
                                                .flex_shrink_0()
                                                .rounded(theme().radius_sm),
                                        )
                                        .seed(book.title),
                                )
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().flex_1())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .truncate()
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(book.title),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .truncate()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(book.author),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col().items_end().gap_0p5())
                                        .child(
                                            Rating::new()
                                                .label(format!("Your rating of {}", book.title))
                                                .step(RatingStep::Half)
                                                .size(RatingSize::Sm)
                                                .value(book.mine)
                                                .on_value_change({
                                                    let book = book.clone();
                                                    let books = books.clone();
                                                    move |next: f64| {
                                                        with_mine(
                                                            &mut books.write(),
                                                            book.title,
                                                            next,
                                                        )
                                                    }
                                                }),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular(),
                                                )
                                                .child(rating_text_of(book.mine, 5)),
                                        ),
                                )
                        }),
                    )),
            )
    }
}
