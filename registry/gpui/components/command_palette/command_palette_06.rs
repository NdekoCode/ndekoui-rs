use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::command::CommandRoot;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::command::{
    CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};

const SCOPES: [&str; 4] = ["Orders", "Customers", "Products", "Notes"];

#[derive(Clone)]
struct Entry {
    scope: usize,
    name: &'static str,
    about: &'static str,
}

const ENTRIES: [Entry; 12] = [
    Entry {
        scope: 0,
        name: "Order 1042",
        about: "Harbor Row, 40 rye loaves",
    },
    Entry {
        scope: 0,
        name: "Order 1043",
        about: "Pinecrest, two plum cakes",
    },
    Entry {
        scope: 0,
        name: "Order 1044",
        about: "Mill Bridge, 90 rolls",
    },
    Entry {
        scope: 1,
        name: "Harbor Row Hotel",
        about: "Orders every weekday",
    },
    Entry {
        scope: 1,
        name: "Pinecrest School",
        about: "Closed until Monday",
    },
    Entry {
        scope: 1,
        name: "Saltmarsh Market",
        about: "Pays by transfer",
    },
    Entry {
        scope: 2,
        name: "Rye loaf",
        about: "14 left today",
    },
    Entry {
        scope: 2,
        name: "Plum cake",
        about: "2 left today",
    },
    Entry {
        scope: 2,
        name: "Poppy roll",
        about: "48 left today",
    },
    Entry {
        scope: 3,
        name: "Rye starter",
        about: "Fed at five, again at noon",
    },
    Entry {
        scope: 3,
        name: "Harbor Row contact",
        about: "Ask for the kitchen door",
    },
    Entry {
        scope: 3,
        name: "Plum supplier",
        about: "Last delivery on the 28th",
    },
];

fn chip_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.12))
        .text_color(theme().primary_ink)
        .flex()
        .h_6()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded_full()
        .px_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .starting(|look| look.scale(0.9).opacity(0.0))
        .svg_look(|look| look.size_3())
}

fn offer_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .ring(theme().hairline, theme().border)
        .flex()
        .h_6()
        .cursor_pointer()
        .items_center()
        .rounded_full()
        .px_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Search {
    query: String,
    scopes: Vec<usize>,
    opened: Option<usize>,
}

impl Search {
    fn type_text(&mut self, text: String) {
        let word = text.strip_suffix(':').map(str::to_lowercase);
        let scope = word.and_then(|word| scope_named(&word));
        if let Some(scope) = scope {
            self.add(scope);
            self.query = String::new();
            return;
        }
        self.query = text;
    }

    fn add(&mut self, scope: usize) {
        if !self.scopes.contains(&scope) {
            self.scopes.push(scope);
        }
    }

    fn remove(&mut self, scope: usize) {
        self.scopes.retain(|kept| *kept != scope);
    }

    fn shown_scopes(&self) -> Vec<usize> {
        if self.scopes.is_empty() {
            return (0..SCOPES.len()).collect();
        }
        self.scopes.clone()
    }

    fn free_scopes(&self) -> Vec<usize> {
        let scopes = 0..SCOPES.len();
        scopes
            .filter(|scope| !self.scopes.contains(scope))
            .collect()
    }

    fn message(&self) -> String {
        match self.opened {
            Some(index) => format!("{} is open", ENTRIES[index].name),
            None => "Type a group and a colon to stay in it, like notes:".to_string(),
        }
    }
}

fn scope_named(word: &str) -> Option<usize> {
    let mut scopes = SCOPES.iter();
    scopes.position(|scope| scope.to_lowercase() == word)
}

fn entries_in(scope: usize) -> Vec<usize> {
    let indexes = 0..ENTRIES.len();
    indexes
        .filter(|index| ENTRIES[*index].scope == scope)
        .collect()
}

fn words_for(index: usize) -> String {
    let entry = &ENTRIES[index];
    format!("{} {}", entry.name, entry.about)
}

pub struct CommandPalette06 {
    key: Key,
}

component!(CommandPalette06);
ndekoui_gpui::default_new!(CommandPalette06);

#[allow(dead_code)]
impl CommandPalette06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CommandPalette06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let search = use_signal(window, cx, Search::default);
        let press_key = {
            let search = search.clone();
            move |event: KeyDownEvent| {
                let is_empty = search.peek().query.is_empty();
                let drops_scope = is_empty && html::key_of(&event).to_string() == "Backspace";
                if drops_scope {
                    search.write().scopes.pop();
                }
            }
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(42.0))
                    .flex_col()
                    .gap_4(),
            )
            .role(Role::Region)
            .aria_label("Search the shop")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_xl()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child("Search the shop"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .role(Role::Status)
                            .child(search.read().message()),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .overflow_hidden()
                            .rounded(theme().radius_xl)
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))]),
                    )
                    .child(
                        CommandRoot::new()
                            .look(Look::new().flex().flex_col().descendants("*", |look| {
                                look.when_data("slot=command-input-wrapper", |look| look.h_12())
                            }))
                            .label("Search the shop")
                            .child(
                                html::tag().on_key_down(press_key).child(
                                    CommandInput::new()
                                        .placeholder("Orders, customers, products, notes")
                                        .aria_label("Search the shop")
                                        .value(search.read().query.clone())
                                        .on_value_change({
                                            let search = search.clone();
                                            move |next: String| search.write().type_text(next)
                                        }),
                                ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .hairline_b()
                                            .border_color(theme().border)
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_1p5()
                                            .px_3()
                                            .py_2(),
                                    )
                                    .role(Role::Group)
                                    .aria_label("Where to search")
                                    .children(search.read().scopes.clone().into_iter().map(
                                        |scope| {
                                            html::button()
                                                .key(scope)
                                                .look(chip_look())
                                                .aria_label(format!(
                                                    "Stop searching only in {}",
                                                    SCOPES[scope]
                                                ))
                                                .on_click({
                                                    let scope = scope.clone();
                                                    let search = search.clone();
                                                    move |_| search.write().remove(scope)
                                                })
                                                .child(SCOPES[scope])
                                                .child(XIcon::new())
                                        },
                                    ))
                                    .children(search.read().free_scopes().into_iter().map(
                                        |scope| {
                                            html::button()
                                                .key(scope)
                                                .look(offer_look())
                                                .aria_label(format!("Search in {}", SCOPES[scope]))
                                                .on_click({
                                                    let scope = scope.clone();
                                                    let search = search.clone();
                                                    move |_| search.write().add(scope)
                                                })
                                                .child(SCOPES[scope])
                                        },
                                    )),
                            )
                            .child(
                                CommandList::new()
                                    .look(Look::new().h_80().max_h_auto())
                                    .child(CommandEmpty::new().child(
                                        "Nothing matches. Try fewer letters, or search everywhere.",
                                    ))
                                    .children(search.read().shown_scopes().into_iter().map(
                                        |scope| {
                                            CommandGroup::new()
                                                .key(scope)
                                                .heading(SCOPES[scope])
                                                .children(entries_in(scope).into_iter().map(
                                                    |index| {
                                                        CommandItem::new()
                                                        .key(index)
                                                        .look(Look::new().h_10())
                                                        .value(words_for(index))
                                                        .on_select({
                                                            let index = index.clone();
                                                            let search = search.clone();
                                                            move |_: String| {
                                                                search.write().opened = Some(index)
                                                            }
                                                        })
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .flex_shrink_0()
                                                                        .font_weight(
                                                                            FontWeight::MEDIUM,
                                                                        ),
                                                                )
                                                                .child(ENTRIES[index].name),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(
                                                                            theme()
                                                                                .muted_foreground,
                                                                        )
                                                                        .truncate()
                                                                        .text_xs()
                                                                        .line_height(rems(1.0)),
                                                                )
                                                                .child(ENTRIES[index].about),
                                                        )
                                                    },
                                                ))
                                        },
                                    )),
                            ),
                    ),
            )
    }
}
