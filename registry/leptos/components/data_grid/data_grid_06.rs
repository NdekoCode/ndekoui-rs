use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{Columns3Icon, RotateCcwIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::sortable::Sortable;
use crate::components::ui::switch::Switch;

use super::parts::cells::{CELL, GRID_CARD, HEAD, HINT, ROW, TOOLBAR, cell_view};
use super::parts::orders::{COLUMNS, Column, ORDERS, Order};

const PANEL: &str = "hairline-t border-border flex flex-col gap-2 p-3 transition-opacity duration-200 starting:opacity-0 md:hairline-l md:w-60 md:shrink-0 md:border-t-0";

const VIEWS: [View; 3] = [
    View {
        name: "Everything",
        columns: &COLUMNS,
    },
    View {
        name: "Money",
        columns: &[Column::Customer, Column::Amount, Column::Due],
    },
    View {
        name: "Packing",
        columns: &[
            Column::Due,
            Column::Customer,
            Column::Status,
            Column::Region,
        ],
    },
];

struct View {
    name: &'static str,
    columns: &'static [Column],
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Choice {
    column: Column,
    is_shown: bool,
}

fn choices_of(columns: &[Column]) -> Vec<Choice> {
    let shown = columns.iter().map(|column| Choice {
        column: *column,
        is_shown: true,
    });
    let hidden = COLUMNS
        .into_iter()
        .filter(|column| !columns.contains(column))
        .map(|column| Choice {
            column,
            is_shown: false,
        });
    shown.chain(hidden).collect()
}

fn shown_of(choices: &[Choice]) -> Vec<Column> {
    let shown = choices.iter().filter(|choice| choice.is_shown);
    shown.map(|choice| choice.column).collect()
}

fn is_shown_in(choices: &[Choice], column: Column) -> bool {
    let mut candidates = choices.iter();
    candidates.any(|choice| choice.column == column && choice.is_shown)
}

fn is_only_one(choices: &[Choice], column: Column) -> bool {
    shown_of(choices) == [column]
}

fn show_in(choices: &mut [Choice], column: Column, is_shown: bool) {
    let found = choices.iter_mut().find(|choice| choice.column == column);
    if let Some(choice) = found {
        choice.is_shown = is_shown;
    }
}

fn is_view(choices: &[Choice], view: &View) -> bool {
    shown_of(choices) == view.columns
}

fn count_text_of(choices: &[Choice]) -> String {
    let shown = shown_of(choices).len();
    format!("{shown} of {} columns", choices.len())
}

fn key_of(choice: Choice) -> String {
    choice.column.label().to_string()
}

fn view_variant_of(is_current: bool) -> ButtonVariant {
    if is_current {
        return ButtonVariant::Secondary;
    }
    ButtonVariant::Ghost
}

fn view_button(view: &'static View, choices: RwSignal<Vec<Choice>>) -> impl IntoView {
    let is_current = move || choices.with(|choices| is_view(choices, view));
    let variant = Signal::derive(move || view_variant_of(is_current()));
    view! {
        <Button
            variant=variant
            size=ButtonSize::Sm
            attr:aria-pressed=move || is_current().to_string()
            on_click=move |_: ev::MouseEvent| choices.set(choices_of(view.columns))
        >
            {view.name}
        </Button>
    }
}

fn choice_row(choice: Choice, choices: RwSignal<Vec<Choice>>) -> AnyView {
    let column = choice.column;
    let is_shown = Signal::derive(move || choices.with(|choices| is_shown_in(choices, column)));
    let is_locked = Signal::derive(move || choices.with(|choices| is_only_one(choices, column)));
    let show = move |next: bool| choices.update(|choices| show_in(choices, column, next));
    view! {
        <div class="flex h-8 min-w-0 flex-1 items-center gap-2 pe-2">
            <span class="min-w-0 flex-1 truncate text-[13px]">{column.label()}</span>
            <Switch
                checked=is_shown
                disabled=is_locked
                attr:aria-label=format!("Show {}", column.label())
                on_checked_change=show
            />
        </div>
    }
    .into_any()
}

fn order_row(order: Order, columns: Memo<Vec<Column>>) -> impl IntoView {
    let cells = move || {
        let columns = columns.get().into_iter();
        let cells = columns.map(|column| {
            let classes = cn(&[CELL, column.align_class()]);
            view! { <td class=classes>{cell_view(order, column)}</td> }
        });
        cells.collect_view()
    };
    view! { <tr class=ROW>{cells}</tr> }
}

#[component]
pub fn DataGrid06() -> impl IntoView {
    let choices = RwSignal::new(choices_of(&COLUMNS));
    let is_open = RwSignal::new(true);
    let columns = Memo::new(move |_| choices.with(|choices| shown_of(choices)));
    let reset = move |_: ev::MouseEvent| choices.set(choices_of(&COLUMNS));
    let toggle_panel = move |_: ev::MouseEvent| is_open.update(|is_open| *is_open = !*is_open);
    let heads = move || {
        let columns = columns.get().into_iter();
        let heads = columns.map(|column| {
            let classes = cn(&[HEAD, column.align_class()]);
            view! { <th scope="col" class=classes>{column.label()}</th> }
        });
        heads.collect_view()
    };
    let rows = ORDERS[..7].iter().map(|order| order_row(*order, columns));
    let views = VIEWS.iter().map(|view| view_button(view, choices));
    view! {
        <section aria-label="Orders with chosen columns" class=cn(&[GRID_CARD, "max-w-4xl"])>
            <div class=TOOLBAR>
                <div
                    role="group"
                    aria-label="Saved views"
                    class="flex flex-wrap items-center gap-1"
                >
                    {views.collect_view()}
                </div>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    class="ml-auto"
                    attr:aria-expanded=move || is_open.get().to_string()
                    on_click=toggle_panel
                >
                    <Columns3Icon />
                    "Columns"
                </Button>
            </div>
            <div class="flex flex-col-reverse md:flex-row">
                <div role="group" tabindex="0" aria-label="Orders" class="hairline-t border-border min-w-0 flex-1 overflow-x-auto focus-visible:ring-ring/25 outline-none focus-visible:ring-[3px] focus-visible:ring-inset">
                    <table class="w-full min-w-md border-separate border-spacing-0">
                        <thead>
                            <tr>{heads}</tr>
                        </thead>
                        <tbody class="[&>tr:last-child>td]:border-b-0">{rows.collect_view()}</tbody>
                    </table>
                </div>
                <Show when=move || is_open.get()>
                    <aside aria-label="Choose columns" class=PANEL>
                        <div class="flex h-7 items-center justify-between">
                            <p role="status" class=cn(&[HINT, "tabular-nums"])>
                                {move || choices.with(|choices| count_text_of(choices))}
                            </p>
                            <Button
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::IconSm
                                attr:aria-label="Bring back the first columns"
                                on_click=reset
                            >
                                <RotateCcwIcon />
                            </Button>
                        </div>
                        <Sortable
                            items=choices
                            aria_label="Columns in order"
                            has_handle=true
                            on_reorder={move |next: Vec<Choice>| choices.set(next)}
                            get_key=key_of
                            get_label=key_of
                            render_item=move |choice: Choice| choice_row(choice, choices)
                        />
                    </aside>
                </Show>
            </div>
        </section>
    }
}
