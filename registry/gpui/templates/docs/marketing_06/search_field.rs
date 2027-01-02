use gpui::{ClickEvent, KeyDownEvent};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{SearchIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

fn clear_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .right_1()
        .top_1_2()
        .size_6()
        .translate_y(relative(-0.5))
}

fn focus_field(field_id: String) {
    page::focus_id(&field_id);
}

pub struct SearchField {
    key: Key,
    id: String,
    value: String,
    label: &'static str,
    placeholder: &'static str,
    size: ControlSize,
    on_change: EventHandler<String>,
    on_enter: EventHandler<()>,
}

component!(SearchField);
ndekoui_gpui::default_new!(SearchField);

#[allow(dead_code)]
impl SearchField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            value: String::new(),
            label: "",
            placeholder: "",
            size: Default::default(),
            on_change: Callback::new(|_| {}),
            on_enter: Callback::new(|_| {}),
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn placeholder(mut self, placeholder: &'static str) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(String) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }

    pub fn on_enter(mut self, on_enter: impl Fn(()) + 'static) -> Self {
        self.on_enter = Callback::new(on_enter);
        self
    }
}

impl RenderOnce for SearchField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            value,
            label,
            placeholder,
            size,
            on_change,
            on_enter,
            ..
        } = self;

        let has_query = !value.is_empty();
        let press_key = {
            let has_query = has_query.clone();
            let on_change = on_change.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                if key == WebKey::Enter {
                    prevent_default();
                    on_enter.call(());
                    return;
                }
                let is_escape = key == WebKey::Escape;
                let clears = is_escape && has_query;
                if clears {
                    prevent_default();
                    stop_propagation();
                    on_change.call(String::new());
                }
            }
        };
        let field_id = id.clone();
        let clear = {
            let on_change = on_change.clone();
            move |_: ClickEvent| {
                on_change.call(String::new());
                focus_field(field_id.clone());
            }
        };
        let label_for = id.clone();
        div()
            .look(Look::new().relative())
            .child(
                html::label()
                    .look(Look::new().sr_only())
                    .r#for(label_for)
                    .child(label),
            )
            .child(
                SearchIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .pointer_events_none()
                        .absolute()
                        .left_2p5()
                        .top_1_2()
                        .size_4()
                        .translate_y(relative(-0.5)),
                ),
            )
            .child(
                Input::new()
                    .look(Look::new().pl_8().pr_8())
                    .id(id)
                    // Drawn last, the field of the sheet is the one that answers.
                    .data("docs-search", true)
                    .r#type("search")
                    .size(size)
                    .placeholder(placeholder)
                    .value(value)
                    .on_value_change(move |next: String| on_change.call(next))
                    .on_key_down(press_key),
            )
            .when(has_query, |parent| {
                parent.child(
                    Button::new()
                        .look(clear_look())
                        .r#type("button")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconSm)
                        .aria_label("Clear the search")
                        .on_click(clear)
                        .child(XIcon::new().look(Look::new().size_3p5())),
                )
            })
    }
}
