use ndekoui_gpui::aria_list_box::{
    Header, ListBox, ListBoxItem, ListBoxSection, SelectionMode, Separator,
};
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::{control_recipe, menu_item, menu_label, menu_separator};
use crate::components::ui::label::Label;
use crate::components::ui::selected_mark::SelectedMark;

#[derive(Clone)]
struct Filling {
    id: &'static str,
    label: &'static str,
}

struct Section {
    name: &'static str,
    items: &'static [Filling],
}

static SECTIONS: [Section; 3] = [
    Section {
        name: "Veggies",
        items: &[
            Filling {
                id: "lettuce",
                label: "Lettuce",
            },
            Filling {
                id: "tomato",
                label: "Tomato",
            },
            Filling {
                id: "onion",
                label: "Onion",
            },
        ],
    },
    Section {
        name: "Protein",
        items: &[
            Filling {
                id: "ham",
                label: "Ham",
            },
            Filling {
                id: "tuna",
                label: "Tuna",
            },
            Filling {
                id: "tofu",
                label: "Tofu",
            },
        ],
    },
    Section {
        name: "Condiments",
        items: &[
            Filling {
                id: "mayonnaise",
                label: "Mayonnaise",
            },
            Filling {
                id: "mustard",
                label: "Mustard",
            },
            Filling {
                id: "ranch",
                label: "Ranch",
            },
        ],
    },
];

fn list_box_look() -> Look {
    Look::new()
        .flex()
        .max_h_72()
        .min_h_20()
        .flex_col()
        .overflow_y_scroll()
        .p_1()
}

fn list_box_focus_look() -> Look {
    Look::new().has_focus_visible(|look| {
        look.border_color(theme().foreground.opacity(0.3))
            .ring(px(3.0), theme().ring.opacity(0.25))
    })
}

fn option_look() -> Look {
    Look::new()
        .cursor_pointer()
        .pr_8()
        .when_data("focused", |look| look.bg(theme().foreground.opacity(0.05)))
        .when_data("hovered", |look| look.bg(theme().foreground.opacity(0.05)))
}

fn mark_look() -> Look {
    Look::new().absolute().right_1p5().transition(
        Moves::MOVE | Moves::OPACITY,
        150,
        Curve::OutStrong,
    )
}

fn mark_state_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new().scale(1.0).opacity(1.0);
    }
    Look::new()
        .scale(0.75)
        .opacity(0.0)
        .transition_duration(100)
}

fn mark_look_of(is_selected: bool) -> Look {
    let state = mark_state_of(is_selected);
    cn([mark_look(), state])
}

pub struct Select51 {
    key: Key,
}

component!(Select51);
ndekoui_gpui::default_new!(Select51);

#[allow(dead_code)]
impl Select51 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select51 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let list_box = cn([control_recipe(), list_box_look(), list_box_focus_look()]);
        let option = cn([menu_item(), option_look()]);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().child("Sandwich fillings"))
            .child(
                ListBox::new()
                    .look(list_box)
                    .aria_label("Sandwich fillings")
                    .selection_mode(SelectionMode::Multiple)
                    .default_selected_keys(vec!["lettuce", "tuna"])
                    .children(SECTIONS.iter().enumerate().flat_map(|(index, section)| {
                        Roots::new()
                            .when(index > 0, |parent| {
                                parent.child(Separator::new().look(menu_separator()))
                            })
                            .child(
                                ListBoxSection::new()
                                    .look(Look::new().flex().flex_col().gap_0p5())
                                    .child(Header::new().look(menu_label()).child(section.name))
                                    .children(section.items.iter().map(|item| {
                                        ListBoxItem::new()
                                            .look(option.clone())
                                            .id(item.id)
                                            .text_value(item.label)
                                            .render(Callback::new(move |is_selected: bool| {
                                                Roots::new().child(item.label).child(
                                                    SelectedMark::new()
                                                        .look(mark_look_of(is_selected)),
                                                )
                                            }))
                                    })),
                            )
                    })),
            )
    }
}
