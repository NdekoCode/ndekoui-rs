use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{PlusIcon, Trash2Icon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::page_moves::focus_on;

use super::parts::controls::{RuleRow, card_look};
use super::parts::fields::{Field, Rule};
use super::parts::query::{Query, ROOT};

fn tab_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_8()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded_full()
        .px_3()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-current=true", |look| {
            look.bg(theme().foreground.opacity(0.07))
                .text_color(theme().foreground)
        })
}

fn name_form_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .hairline_t()
        .border_color(theme().border)
        .flex()
        .flex_wrap()
        .items_end()
        .gap_2()
        .px_4()
        .py_3()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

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

pub struct QueryBuilder02 {
    key: Key,
}

component!(QueryBuilder02);
ndekoui_gpui::default_new!(QueryBuilder02);

#[allow(dead_code)]
impl QueryBuilder02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for QueryBuilder02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let library = use_signal(window, cx, Library::new);
        let first = library.peek().query_of(0);
        let query = use_signal(window, cx, || first);
        let id = use_id(window, cx);
        let field_id = use_signal(window, cx, || id);
        let open = {
            let library = library.clone();
            let query = query.clone();
            move |id: usize| {
                let next = library.peek().query_of(id);
                library.write().current = id;
                library.write().stop_naming();
                query.set(next);
            }
        };
        let save = {
            let library = library.clone();
            let query = query.clone();
            move |_: ClickEvent| {
                let next = query.peek().clone();
                library.write().update(next);
            }
        };
        let start_naming = {
            let field_id = field_id.clone();
            let library = library.clone();
            move |_: ClickEvent| {
                library.write().is_naming = true;
                focus_on(&field_id.peek());
            }
        };
        let submit = {
            let field_id = field_id.clone();
            let library = library.clone();
            let query = query.clone();
            move |_: FormEvent| {
                prevent_default();
                let next = query.peek().clone();
                let is_saved = library.write().save_as(next);
                if is_saved {
                    focus_on(&opener_id_of(&field_id.peek()));
                }
            }
        };
        let cancel = {
            let field_id = field_id.clone();
            let library = library.clone();
            move || {
                library.write().stop_naming();
                focus_on(&opener_id_of(&field_id.peek()));
            }
        };
        let press_key = {
            let cancel = cancel.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) == WebKey::Escape {
                    cancel();
                }
            }
        };
        let remove = {
            let library = library.clone();
            let query = query.clone();
            move |_: ClickEvent| {
                let next = library.write().remove_current();
                let query_left = library.peek().query_of(next);
                query.set(query_left);
            }
        };
        let undo_changes = {
            let library = library.clone();
            let query = query.clone();
            move |_: ClickEvent| {
                let current = library.peek().current;
                let before = library.peek().query_of(current);
                query.set(before);
            }
        };
        div()
            .look(cn([card_look(), Look::new().max_w(rems(42.0))]))
            .role(Role::Region)
            .aria_label("Customers")
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .flex()
                            .gap_1()
                            .overflow_x_scroll()
                            .p_2(),
                    )
                    .role(Role::Navigation)
                    .aria_label("Saved filters")
                    .children(library.read().tabs().into_iter().map(|tab| {
                        html::button()
                            .key(tab.0)
                            .look(tab_look())
                            .when_some(
                                current_of(library.read().current == tab.0),
                                |parent, text| parent.aria_current(text),
                            )
                            .on_click({
                                let open = open.clone();
                                let tab = tab.clone();
                                move |_| open(tab.0)
                            })
                            .child(tab.1.clone())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(library.read().count_of_filter(tab.0)),
                            )
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2().p_4())
                    .children(
                        query
                            .read()
                            .children_of(ROOT)
                            .into_iter()
                            .map(|id| RuleRow::new(query).key(id).id(id)),
                    )
                    .when(query.read().is_empty(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0)),
                                )
                                .child("No rule, so everyone is in the list."),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_1())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click({
                                        let query = query.clone();
                                        move |_| {
                                            query.write().add_rule(ROOT, Rule::new(Field::Town))
                                        }
                                    })
                                    .child(PlusIcon::new())
                                    .child("Rule"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .ml_auto()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_1(),
                                    )
                                    .when(library.read().is_changed(&query.read()), |parent| {
                                        parent
                                            .child(
                                                Button::new()
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::Sm)
                                                    .on_click(undo_changes)
                                                    .child("Undo changes"),
                                            )
                                            .child(
                                                Button::new()
                                                    .variant(ButtonVariant::Outline)
                                                    .size(ButtonSize::Sm)
                                                    .disabled(library.read().current().is_none())
                                                    .on_click(save)
                                                    .child("Save"),
                                            )
                                    })
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .id(opener_id_of(&field_id.peek()))
                                            .on_click(start_naming)
                                            .child("Save as new"),
                                    )
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::IconSm)
                                            .aria_label("Delete this filter")
                                            .disabled(library.read().saved.len() < 2)
                                            .on_click(remove)
                                            .child(Trash2Icon::new()),
                                    ),
                            ),
                    ),
            )
            .when(library.read().is_naming, |parent| {
                parent.child(control::form(
                    submit,
                    html::tag()
                        .look(name_form_look())
                        .on_key_down(press_key)
                        .child(
                            div()
                                .look(Look::new().flex().min_w_48().flex_1().flex_col().gap_1())
                                .child(
                                    Label::new()
                                        .r#for(field_id.peek().clone())
                                        .child("Name of the filter"),
                                )
                                .child(
                                    Input::new()
                                        .id(field_id.peek().clone())
                                        .aria_invalid(library.read().shown_problem().is_some())
                                        .value(library.read().name.clone())
                                        .on_value_change({
                                            let library = library.clone();
                                            move |next: String| library.write().name = next
                                        }),
                                ),
                        )
                        .child(
                            Button::new()
                                .r#type("submit")
                                .disabled(library.read().name_problem().is_some())
                                .child("Save filter"),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .on_click(move |_| cancel())
                                .child("Cancel"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().destructive_ink)
                                        .min_h_4()
                                        .w_full()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .role(Role::Status)
                                .child(library.read().shown_problem().unwrap_or_default()),
                        ),
                ))
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .flex()
                            .flex_col(),
                    )
                    .role(Role::List)
                    .aria_label("Matching customers")
                    .children(query.read().matching().into_iter().map(|customer| {
                        div()
                            .id(customer.name)
                            .look(
                                Look::new()
                                    .hairline_b()
                                    .border_color(theme().border)
                                    .flex()
                                    .h_11()
                                    .items_center()
                                    .gap_3()
                                    .px_4()
                                    .text_size(px(13.0))
                                    .transition(Moves::OPACITY, 200, Curve::Default)
                                    .last(|look| look.border_b_0())
                                    .starting(|look| look.opacity(0.0)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(customer.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .hidden()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .sm(|look| look.block()),
                                    )
                                    .child(customer.town),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .w_20()
                                            .text_right()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(count_of(customer.orders as usize, "order", None)),
                            )
                    }))
                    .when(query.read().matching().is_empty(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .px_4()
                                        .py_8()
                                        .text_center()
                                        .text_size(px(13.0)),
                                )
                                .child("Nobody matches these rules."),
                        )
                    }),
            )
    }
}
