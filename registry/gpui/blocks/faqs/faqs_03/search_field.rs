use gpui::KeyDownEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{SearchIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::data::SECTION;

#[allow(dead_code)]
pub struct SearchField {
    key: Key,
    query: String,
    list_id: String,
    is_clear_pressed: bool,
    on_type: EventHandler<String>,
    on_clear: EventHandler<()>,
}

component!(SearchField);
ndekoui_gpui::default_new!(SearchField);

#[allow(dead_code)]
impl SearchField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            query: String::new(),
            list_id: String::new(),
            is_clear_pressed: false,
            on_type: Callback::new(|_| {}),
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn list_id(mut self, list_id: impl Into<String>) -> Self {
        self.list_id = list_id.into();
        self
    }

    pub fn is_clear_pressed(mut self, is_clear_pressed: bool) -> Self {
        self.is_clear_pressed = is_clear_pressed;
        self
    }

    pub fn on_type(mut self, on_type: impl Fn(String) + 'static) -> Self {
        self.on_type = Callback::new(on_type);
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for SearchField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            query,
            is_clear_pressed,
            on_type,
            on_clear,
            ..
        } = self;

        let input_id = use_id(window, cx);
        let has_query = !query.is_empty();
        let clear_on_escape = {
            let has_query = has_query.clone();
            let on_clear = on_clear.clone();
            move |event: KeyDownEvent| {
                let is_escape = html::key_of(&event) == WebKey::Escape;
                if !is_escape {
                    return;
                }
                if !has_query {
                    return;
                }
                prevent_default();
                on_clear.call(());
            }
        };
        let pressed_look = pressed_quiet_of(is_clear_pressed);
        let clear_look = cn([
            Look::new()
                .text_color(theme().muted_foreground)
                .absolute()
                .right_1()
                .top_1_2()
                .translate_y(relative(-0.5)),
            pressed_look,
        ]);
        div()
            .look(Look::new().relative())
            .child(
                html::label()
                    .look(Look::new().sr_only())
                    .r#for(input_id.clone())
                    .child(SECTION.search_label),
            )
            .child(
                SearchIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .pointer_events_none()
                        .absolute()
                        .left_3()
                        .top_1_2()
                        .size_4()
                        .translate_y(relative(-0.5)),
                ),
            )
            .child(
                Input::new()
                    .look(Look::new().pl_9().pr_10())
                    .id(input_id.clone())
                    .r#type("search")
                    .size(ControlSize::Lg)
                    .placeholder(SECTION.search_placeholder)
                    .value(query)
                    .on_value_change(move |value: String| on_type.call(value))
                    .on_key_down(clear_on_escape),
            )
            .when(has_query, |parent| {
                parent.child(
                    Button::new()
                        .look(clear_look)
                        .r#type("button")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconSm)
                        .aria_label("Clear the search")
                        .on_click(move |_| on_clear.call(()))
                        .child(XIcon::new()),
                )
            })
    }
}
