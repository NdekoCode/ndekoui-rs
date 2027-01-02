use gpui::{Pixels, Point, Role};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::lib::recipes::menu_item;
use crate::components::ui::selected_mark::SelectedMark;

#[derive(Clone, Copy, PartialEq)]
pub struct ListOption {
    pub value: &'static str,
    pub label: &'static str,
}

pub const OPTION_HEIGHT_PX: f64 = 32.0;

pub const LISTBOX_PADDING_PX: f64 = 4.0;

fn mark_look() -> Look {
    Look::new().absolute().right_1p5().transition(
        Moves::MOVE | Moves::OPACITY,
        150,
        Curve::OutStrong,
    )
}
fn listbox_look() -> Look {
    Look::new()
        .surface_raised()
        .rounded(theme().radius_xl)
        .p_1()
}
fn option_look() -> Look {
    Look::new().cursor_pointer().pr_8()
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

pub fn option_id_of(list_id: &str, value: &str) -> String {
    format!("{list_id}-{value}")
}

pub fn index_of_option(options: &[ListOption], value: &str) -> Option<usize> {
    options.iter().position(|option| option.value == value)
}

pub fn label_of_value(options: &[ListOption], value: &str) -> &'static str {
    let found = options.iter().find(|candidate| candidate.value == value);
    let Some(option) = found else {
        return "";
    };
    option.label
}

fn index_below(current: Option<usize>, last_index: usize) -> usize {
    let Some(current) = current else {
        return 0;
    };
    let next = current + 1;
    next.min(last_index)
}

fn index_above(current: Option<usize>) -> usize {
    let Some(current) = current else {
        return 0;
    };
    current.saturating_sub(1)
}

pub fn next_highlight_of(
    options: &[ListOption],
    current: Option<&str>,
    key: &str,
) -> Option<&'static str> {
    let last_index = options.len().checked_sub(1)?;
    let current_index = current.and_then(|current| index_of_option(options, current));
    let index = match key {
        "ArrowDown" => index_below(current_index, last_index),
        "ArrowUp" => index_above(current_index),
        "Home" => 0,
        "End" => last_index,
        _ => return None,
    };
    Some(options[index].value)
}

pub fn option_value_at(
    list_id: &str,
    options: &[ListOption],
    point: Point<Pixels>,
) -> Option<&'static str> {
    let is_under = |option: &&ListOption| {
        let place = page::place_of(&option_id_of(list_id, option.value));
        place.is_some_and(|place| place.contains(&point))
    };
    let found = options.iter().find(is_under);
    found.map(|option| option.value)
}

pub struct InlineListbox {
    key: Key,
    id: String,
    label: String,
    options: &'static [ListOption],
    value: &'static str,
    highlighted: Option<&'static str>,
    on_highlight: Callback<Option<&'static str>>,
    on_pick: Callback<&'static str>,
    look: Option<Look>,
}

component!(InlineListbox);

#[allow(dead_code)]
impl InlineListbox {
    #[track_caller]
    pub fn new(options: &'static [ListOption]) -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            label: String::new(),
            options,
            value: "",
            highlighted: None,
            on_highlight: Callback::new(|_| {}),
            on_pick: Callback::new(|_| {}),
            look: None,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn highlighted(mut self, highlighted: &'static str) -> Self {
        self.highlighted = Some(highlighted);
        self
    }

    pub fn on_highlight(mut self, on_highlight: impl Fn(Option<&'static str>) + 'static) -> Self {
        self.on_highlight = Callback::new(on_highlight);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(&'static str) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for InlineListbox {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            options,
            value,
            highlighted,
            on_highlight,
            on_pick,
            look,
            ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([listbox_look(), caller_looks]);
        let row_look = cn([menu_item(), option_look()]);
        html::tag()
            .look(looks)
            .id(id.clone())
            .role(Role::ListBox)
            .aria_label(label)
            .children(options.iter().copied().map(|option| {
                html::tag()
                    .key(option.value)
                    .look(row_look.clone())
                    .id(option_id_of(&id, option.value))
                    .role(Role::ListBoxOption)
                    .aria_selected(option.value == value)
                    .data("highlighted", highlighted == Some(option.value))
                    .on_pointer_move({
                        let on_highlight = on_highlight.clone();
                        let option = option.clone();
                        move |_| on_highlight.call(Some(option.value))
                    })
                    .on_click({
                        let on_pick = on_pick.clone();
                        let option = option.clone();
                        move |_| on_pick.call(option.value)
                    })
                    .child(option.label)
                    .child(
                        SelectedMark::new()
                            .look(cn([mark_look(), mark_state_of(option.value == value)])),
                    )
            }))
    }
}
