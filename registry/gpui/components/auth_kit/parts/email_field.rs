use gpui::FocusHandle;
use ndekoui_gpui::control;
use ndekoui_gpui::prelude::*;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

fn focus_node(node: FocusHandle) {
    spawn(async move {
        control::focus(&node);
    });
}

pub struct EmailField {
    key: Key,
    label: String,
    value: String,
    error: Option<String>,
    read_only: bool,
    auto_focus: bool,
    on_value_change: EventHandler<String>,
}

component!(EmailField);
ndekoui_gpui::default_new!(EmailField);

#[allow(dead_code)]
impl EmailField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            value: String::new(),
            error: None,
            read_only: false,
            auto_focus: false,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn auto_focus(mut self, auto_focus: bool) -> Self {
        self.auto_focus = auto_focus;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for EmailField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            error,
            read_only,
            auto_focus,
            on_value_change,
            ..
        } = self;

        let has_error = error.is_some();
        let mount_input = move |event: FocusHandle| {
            if auto_focus {
                focus_node(event);
            }
        };
        Field::new()
            .look(Look::new().gap_0())
            .invalid(has_error)
            .child(FieldLabel::new().look(Look::new().mb_1p5()).child(label))
            .child(
                Input::new()
                    .r#type("email")
                    .placeholder("name@company.com")
                    .readonly(read_only)
                    .value(value)
                    .on_value_change(move |text: String| on_value_change.call(text))
                    .on_mounted(mount_input),
            )
            .child(ErrorPresence::new().error(error))
    }
}
