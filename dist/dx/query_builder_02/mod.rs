use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PlusIcon, Trash2Icon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;
use crate::components::label::Label;
use crate::components::page_moves::focus_on;

use self::parts::controls::{CARD, RuleRow};
use self::parts::fields::{Field, Rule};
use self::parts::query::{Query, ROOT};

const TAB: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/40 aria-[current=true]:bg-foreground/[0.07] aria-[current=true]:text-foreground flex h-8 shrink-0 cursor-pointer items-center gap-2 rounded-full px-3 text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const NAME_FORM: &str = "bg-foreground/[0.03] hairline-t border-border flex flex-wrap items-end gap-2 px-4 py-3 transition-opacity duration-200 starting:opacity-0";

#[derive(Clone, Debug, PartialEq)]
struct Saved {
    id: usize,
    name: String,
    query: Query,
}

#[derive(Clone, Debug, PartialEq)]
struct Library {
    saved: Vec<Saved>,
    current: usize,
    is_naming: bool,
    name: String,
}

impl Library {
    fn new() -> Self {
        let regulars = Query::of(vec![
            Rule::with(Field::Plan, "is", "Weekly"),
            Rule::with(Field::LastVisit, "is under", "5"),
        ]);
        let quiet = Query::of(vec![Rule::with(Field::LastVisit, "is over", "30")]);
        let big = Query::of(vec![Rule::with(Field::Spent, "is over", "3000")]);
        let filters = [
            ("Regulars", regulars),
            ("Gone quiet", quiet),
            ("Big orders", big),
        ];
        let saved = filters.into_iter().enumerate();
        Self {
            saved: saved
                .map(|(id, (name, query))| Saved {
                    id,
                    name: name.to_string(),
                    query,
                })
                .collect(),
            current: 0,
            is_naming: false,
            name: String::new(),
        }
    }

    fn current(&self) -> Option<&Saved> {
        self.saved.iter().find(|saved| saved.id == self.current)
    }

    fn query_of(&self, id: usize) -> Query {
        let found = self.saved.iter().find(|saved| saved.id == id);
        found
            .map(|saved| saved.query.clone())
            .unwrap_or_else(Query::new)
    }

    fn is_changed(&self, query: &Query) -> bool {
        self.current().is_none_or(|saved| saved.query != *query)
    }

    fn update(&mut self, query: Query) {
        let current = self.current;
        let mut saved = self.saved.iter_mut();
        if let Some(saved) = saved.find(|saved| saved.id == current) {
            saved.query = query;
        }
    }

    fn save_as(&mut self, query: Query) -> bool {
        let name = self.name.trim().to_string();
        if self.name_problem().is_some() {
            return false;
        }
        let ids = self.saved.iter().map(|saved| saved.id);
        let id = ids.max().map_or(0, |last| last + 1);
        self.saved.push(Saved { id, name, query });
        self.current = id;
        self.stop_naming();
        true
    }

    fn name_problem(&self) -> Option<&'static str> {
        let name = self.name.trim();
        if name.is_empty() {
            return Some("Give the filter a name");
        }
        let mut saved = self.saved.iter();
        let is_taken = saved.any(|saved| saved.name.eq_ignore_ascii_case(name));
        is_taken.then_some("Another filter has this name")
    }

    fn stop_naming(&mut self) {
        self.is_naming = false;
        self.name = String::new();
    }

    fn remove_current(&mut self) -> usize {
        let current = self.current;
        self.saved.retain(|saved| saved.id != current);
        self.current = self.saved.first().map(|saved| saved.id).unwrap_or_default();
        self.current
    }

    fn tabs(&self) -> Vec<(usize, String)> {
        let tabs = self.saved.iter();
        tabs.map(|saved| (saved.id, saved.name.clone())).collect()
    }

    fn count_of_filter(&self, id: usize) -> String {
        self.query_of(id).matching().len().to_string()
    }

    fn shown_problem(&self) -> Option<&'static str> {
        let has_typed = !self.name.is_empty();
        self.name_problem().filter(|_| has_typed)
    }
}

fn current_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("true")
}

fn opener_id_of(field: &str) -> String {
    format!("{field}-opener")
}

#[component]
pub fn QueryBuilder02() -> Element {
    let mut library = use_signal(Library::new);
    let first = library.peek().query_of(0);
    let mut query = use_signal(|| first);
    let id = use_id();
    let field_id = use_signal(|| id);
    let mut open = move |id: usize| {
        let next = library.peek().query_of(id);
        library.write().current = id;
        library.write().stop_naming();
        query.set(next);
    };
    let save = move |_: MouseEvent| {
        let next = query.peek().clone();
        library.write().update(next);
    };
    let start_naming = move |_: MouseEvent| {
        library.write().is_naming = true;
        focus_on(&field_id.peek());
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let next = query.peek().clone();
        let is_saved = library.write().save_as(next);
        if is_saved {
            focus_on(&opener_id_of(&field_id.peek()));
        }
    };
    let mut cancel = move || {
        library.write().stop_naming();
        focus_on(&opener_id_of(&field_id.peek()));
    };
    let press_key = move |event: KeyboardEvent| {
        if event.key() == Key::Escape {
            cancel();
        }
    };
    let remove = move |_: MouseEvent| {
        let next = library.write().remove_current();
        let query_left = library.peek().query_of(next);
        query.set(query_left);
    };
    let undo_changes = move |_: MouseEvent| {
        let current = library.peek().current;
        let before = library.peek().query_of(current);
        query.set(before);
    };
    rsx! {
        section { aria_label: "Customers", class: cn(&[CARD, "max-w-2xl"]),
            nav {
                aria_label: "Saved filters",
                class: "hairline-b border-border flex gap-1 overflow-x-auto p-2",
                for tab in library.read().tabs() {
                    button {
                        key: "{tab.0}",
                        r#type: "button",
                        aria_current: current_of(library.read().current == tab.0),
                        class: TAB,
                        onclick: move |_| open(tab.0),
                        {tab.1}
                        span { class: "text-muted-foreground text-xs tabular-nums",
                            {library.read().count_of_filter(tab.0)}
                        }
                    }
                }
            }
            div { class: "flex flex-col gap-2 p-4",
                for id in query.read().children_of(ROOT) {
                    RuleRow { key: "{id}", id, query }
                }
                if query.read().is_empty() {
                    p { class: "text-muted-foreground text-[13px]",
                        "No rule, so everyone is in the list."
                    }
                }
                div { class: "flex flex-wrap items-center gap-1",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| query.write().add_rule(ROOT, Rule::new(Field::Town)),
                        PlusIcon {}
                        "Rule"
                    }
                    div { class: "ml-auto flex flex-wrap items-center gap-1",
                        if library.read().is_changed(&query.read()) {
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                onclick: undo_changes,
                                "Undo changes"
                            }
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                disabled: library.read().current().is_none(),
                                onclick: save,
                                "Save"
                            }
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            id: opener_id_of(&field_id.peek()),
                            onclick: start_naming,
                            "Save as new"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: "Delete this filter",
                            disabled: library.read().saved.len() < 2,
                            onclick: remove,
                            Trash2Icon {}
                        }
                    }
                }
            }
            if library.read().is_naming {
                form { class: NAME_FORM, novalidate: true, onsubmit: submit, onkeydown: press_key,
                    div { class: "flex min-w-48 flex-1 flex-col gap-1",
                        Label { r#for: field_id.peek().clone(), "Name of the filter" }
                        Input {
                            id: field_id.peek().clone(),
                            aria_invalid: library.read().shown_problem().is_some().to_string(),
                            value: library.read().name.clone(),
                            on_value_change: move |next: String| library.write().name = next,
                        }
                    }
                    Button { r#type: "submit", disabled: library.read().name_problem().is_some(),
                        "Save filter"
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| cancel(),
                        "Cancel"
                    }
                    p { role: "status", class: "text-destructive-ink min-h-4 w-full text-xs",
                        {library.read().shown_problem().unwrap_or_default()}
                    }
                }
            }
            ul { aria_label: "Matching customers", class: "hairline-t border-border flex flex-col",
                for customer in query.read().matching() {
                    li {
                        key: "{customer.name}",
                        class: "hairline-b border-border flex h-11 items-center gap-3 px-4 text-[13px] transition-opacity duration-200 last:border-b-0 starting:opacity-0",
                        span { class: "min-w-0 flex-1 truncate font-medium", {customer.name} }
                        span { class: "text-muted-foreground hidden text-xs sm:block",
                            {customer.town}
                        }
                        span { class: "text-muted-foreground w-20 text-right text-xs tabular-nums",
                            {count_of(customer.orders as usize, "order", None)}
                        }
                    }
                }
                if query.read().matching().is_empty() {
                    li { class: "text-muted-foreground px-4 py-8 text-center text-[13px]",
                        "Nobody matches these rules."
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
