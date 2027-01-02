use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::FilterIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::menubar::{
    Menubar, MenubarCheckboxItem, MenubarItem, MenubarMenu, MenubarRadioGroup, MenubarRadioItem,
    MenubarSeparator,
};

fn frame_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(42.0))
        .flex_col()
        .gap_1()
        .rounded(theme().radius_2xl)
        .p_1()
}

fn sheet_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .min_h_64()
        .overflow_x_scroll()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn cell_look() -> Look {
    Look::new()
        .h_10()
        .px_3()
        .text_left()
        .text_size(px(13.0))
        .whitespace_nowrap()
}

fn head_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .h_9()
        .px_3()
        .text_left()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
}

const SORTS: [(&str, &str); 3] = [
    ("due", "Return date"),
    ("name", "Item name"),
    ("fee", "Highest fee"),
];

const STATES: [Lending; 3] = [Lending::Out, Lending::Late, Lending::Back];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lending {
    Out,
    Late,
    Back,
}

impl Lending {
    fn label(self) -> &'static str {
        match self {
            Self::Out => "Out",
            Self::Late => "Late",
            Self::Back => "Returned",
        }
    }

    fn tone(self) -> BadgeVariant {
        match self {
            Self::Out => BadgeVariant::Secondary,
            Self::Late => BadgeVariant::Destructive,
            Self::Back => BadgeVariant::Success,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Loan {
    item: &'static str,
    borrower: &'static str,
    day: u32,
    fee: u32,
    state: Lending,
}

const LOANS: [Loan; 6] = [
    Loan {
        item: "Tile cutter",
        borrower: "Marlo Venn",
        day: 14,
        fee: 18,
        state: Lending::Out,
    },
    Loan {
        item: "Ladder, 4 m",
        borrower: "Ines Okafor",
        day: 9,
        fee: 12,
        state: Lending::Late,
    },
    Loan {
        item: "Pressure washer",
        borrower: "Tova Brandt",
        day: 21,
        fee: 35,
        state: Lending::Out,
    },
    Loan {
        item: "Sander",
        borrower: "Reza Amini",
        day: 3,
        fee: 9,
        state: Lending::Back,
    },
    Loan {
        item: "Garden drill",
        borrower: "Ines Okafor",
        day: 17,
        fee: 28,
        state: Lending::Out,
    },
    Loan {
        item: "Paint sprayer",
        borrower: "Colm Reyes",
        day: 6,
        fee: 22,
        state: Lending::Late,
    },
];

fn rows_of(sort: &str, shown: &[Lending]) -> Vec<Loan> {
    let kept = LOANS.into_iter().filter(|loan| shown.contains(&loan.state));
    let mut rows: Vec<Loan> = kept.collect();
    match sort {
        "name" => rows.sort_by_key(|loan| loan.item),
        "fee" => rows.sort_by_key(|loan| std::cmp::Reverse(loan.fee)),
        _ => rows.sort_by_key(|loan| loan.day),
    }
    rows
}

fn toggled(mut shown: Vec<Lending>, state: Lending) -> Vec<Lending> {
    if shown.contains(&state) {
        shown.retain(|listed| *listed != state);
        return shown;
    }
    shown.push(state);
    shown
}

fn total_text_of(rows: &[Loan]) -> String {
    let count = rows.len();
    let fees: u32 = rows.iter().map(|loan| loan.fee).sum();
    match count {
        1 => format!("1 loan, ${fees} in fees"),
        _ => format!("{count} loans, ${fees} in fees"),
    }
}

pub struct Menubar03 {
    key: Key,
}

component!(Menubar03);
ndekoui_gpui::default_new!(Menubar03);

#[allow(dead_code)]
impl Menubar03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Menubar03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let sort = use_signal(window, cx, || "due".to_string());
        let shown = use_signal(window, cx, || STATES.to_vec());
        let has_borrower = use_signal(window, cx, || true);
        let has_fee = use_signal(window, cx, || true);
        let rows = rows_of(&sort.read(), &shown.read());
        let is_empty = rows.is_empty();
        let total = total_text_of(&rows);
        div()
            .look(frame_look())
            .child(
                Menubar::new()
                    .look(
                        Look::new()
                            .bg(transparent_black())
                            .shadow_none()
                            .ring_width(px(0.0)),
                    )
                    .label("Loans table")
                    .child(
                        MenubarMenu::new()
                            .value("show")
                            .label("Show")
                            .children(STATES.into_iter().map(|state| {
                                MenubarCheckboxItem::new()
                                    .key(state.label())
                                    .checked(shown.read().contains(&state))
                                    .on_checked_change({
                                        let shown = shown.clone();
                                        let state = state.clone();
                                        move |_: bool| {
                                            let next = toggled(shown.cloned(), state);
                                            shown.set(next);
                                        }
                                    })
                                    .child(state.label())
                            }))
                            .child(MenubarSeparator::new())
                            .child(
                                MenubarItem::new()
                                    .on_click({
                                        let shown = shown.clone();
                                        move |_| shown.set(vec![Lending::Late])
                                    })
                                    .child("Only late loans"),
                            )
                            .child(
                                MenubarItem::new()
                                    .on_click({
                                        let shown = shown.clone();
                                        move |_| shown.set(STATES.to_vec())
                                    })
                                    .child("Every loan"),
                            ),
                    )
                    .child(
                        MenubarMenu::new().value("sort").label("Sort").child(
                            MenubarRadioGroup::new()
                                .value(sort())
                                .on_value_change(move |next: String| sort.set(next))
                                .children(SORTS.into_iter().map(|(value, label)| {
                                    MenubarRadioItem::new().key(value).value(value).child(label)
                                })),
                        ),
                    )
                    .child(
                        MenubarMenu::new()
                            .value("columns")
                            .label("Columns")
                            .child(
                                MenubarCheckboxItem::new()
                                    .checked(has_borrower())
                                    .on_checked_change({
                                        let has_borrower = has_borrower.clone();
                                        move |next: bool| has_borrower.set(next)
                                    })
                                    .child("Borrower"),
                            )
                            .child(
                                MenubarCheckboxItem::new()
                                    .checked(has_fee())
                                    .on_checked_change({
                                        let has_fee = has_fee.clone();
                                        move |next: bool| has_fee.set(next)
                                    })
                                    .child("Fee"),
                            ),
                    ),
            )
            .child(
                html::tag()
                    .look(sheet_look())
                    .role(Role::Group)
                    .tabindex(0)
                    .aria_label("Loans")
                    .map(|parent| {
                        if is_empty {
                            return parent.child(
                                EmptyState::new()
                                    .title("No loan to show")
                                    .description("Every state is hidden in the Show menu.")
                                    .icon(FilterIcon::new().into_any_element())
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Outline)
                                            .on_click(move |_| shown.set(STATES.to_vec()))
                                            .child("Show every loan"),
                                    ),
                            );
                        }
                        parent.child(
                            html::table()
                                .look(Look::new().w_full())
                                .child(
                                    html::table_part().child(
                                        html::table_row()
                                            .child(
                                                html::table_cell().look(head_look()).child("Item"),
                                            )
                                            .when(has_borrower(), |parent| {
                                                parent.child(
                                                    html::table_cell()
                                                        .look(head_look())
                                                        .child("Borrower"),
                                                )
                                            })
                                            .child(
                                                html::table_cell().look(head_look()).child("Due"),
                                            )
                                            .when(has_fee(), |parent| {
                                                parent.child(
                                                    html::table_cell()
                                                        .look(head_look())
                                                        .child("Fee"),
                                                )
                                            })
                                            .child(
                                                html::table_cell().look(head_look()).child("State"),
                                            ),
                                    ),
                                )
                                .child(html::table_part().children(rows.into_iter().map(|loan| {
                                    html::table_row()
                                        .key(loan.item)
                                        .look(
                                            Look::new()
                                                .transition(Moves::COLORS, 150, Curve::Default)
                                                .hover(|look| {
                                                    look.bg(theme().foreground.opacity(0.03))
                                                }),
                                        )
                                        .child(
                                            html::table_cell().look(cell_look()).child(loan.item),
                                        )
                                        .when(has_borrower(), |parent| {
                                            parent.child(
                                                html::table_cell()
                                                    .look(cell_look())
                                                    .child(loan.borrower),
                                            )
                                        })
                                        .child(
                                            html::table_cell().look(cell_look()).child(
                                                div()
                                                    .look(Look::new().tabular())
                                                    .child(format!("May {}", loan.day)),
                                            ),
                                        )
                                        .when(has_fee(), |parent| {
                                            parent.child(
                                                html::table_cell().look(cell_look()).child(
                                                    div()
                                                        .look(Look::new().tabular())
                                                        .child(format!("${}", loan.fee)),
                                                ),
                                            )
                                        })
                                        .child(
                                            html::table_cell().look(cell_look()).child(
                                                Badge::new()
                                                    .variant(loan.state.tone())
                                                    .child(loan.state.label()),
                                            ),
                                        )
                                }))),
                        )
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_3()
                            .py_1p5()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(total),
            )
    }
}
