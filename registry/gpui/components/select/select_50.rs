use ndekoui_gpui::aria_list_box::{ListBox, ListBoxItem, SelectionMode};
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::{control_recipe, menu_item};
use crate::components::ui::label::Label;
use crate::components::ui::selected_mark::SelectedMark;

#[derive(Clone)]
struct Framework {
    id: &'static str,
    label: &'static str,
}

static FRAMEWORKS: [Framework; 4] = [
    Framework {
        id: "react",
        label: "React",
    },
    Framework {
        id: "vue",
        label: "Vue",
    },
    Framework {
        id: "angular",
        label: "Angular",
    },
    Framework {
        id: "svelte",
        label: "Svelte",
    },
];

fn list_box_look() -> Look {
    Look::new()
        .flex()
        .max_h_72()
        .min_h_20()
        .flex_col()
        .gap_0p5()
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

pub struct Select50 {
    key: Key,
}

component!(Select50);
ndekoui_gpui::default_new!(Select50);

#[allow(dead_code)]
impl Select50 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select50 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let list_box = cn([control_recipe(), list_box_look(), list_box_focus_look()]);
        let option = cn([menu_item(), option_look()]);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().child("Frameworks"))
            .child(
                ListBox::new()
                    .look(list_box)
                    .aria_label("Frameworks")
                    .selection_mode(SelectionMode::Multiple)
                    .default_selected_keys(vec!["react", "vue"])
                    .children(FRAMEWORKS.iter().map(|framework| {
                        ListBoxItem::new()
                            .look(option.clone())
                            .id(framework.id)
                            .text_value(framework.label)
                            .render(Callback::new(move |is_selected: bool| {
                                Roots::new()
                                    .child(framework.label)
                                    .child(SelectedMark::new().look(mark_look_of(is_selected)))
                            }))
                    })),
            )
    }
}
