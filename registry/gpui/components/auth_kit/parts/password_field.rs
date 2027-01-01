use gpui::FocusHandle;
use ndekoui_gpui::control;
use ndekoui_gpui::icons::{EyeIcon, EyeOffIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

fn input_type_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return "text";
    }
    "password"
}

fn reveal_label_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return "Hide password";
    }
    "Show password"
}

fn reveal_glyph_of(is_revealed: bool) -> AnyElement {
    if is_revealed {
        return EyeOffIcon::new().into_any_element();
    }
    EyeIcon::new().into_any_element()
}

fn focus_node(node: FocusHandle) {
    spawn(async move {
        control::focus(&node);
    });
}

#[allow(dead_code)]
pub struct PasswordField {
    key: Key,
    label: String,
    value: String,
    error: Option<String>,
    autocomplete: &'static str,
    read_only: bool,
    auto_focus: bool,
    aside: Option<AnyElement>,
    on_value_change: EventHandler<String>,
    children: Vec<AnyElement>,
}

component!(PasswordField);
ndekoui_gpui::default_new!(PasswordField);

#[allow(dead_code)]
impl PasswordField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            value: String::new(),
            error: None,
            autocomplete: "",
            read_only: false,
            auto_focus: false,
            aside: None,
            on_value_change: Callback::new(|_| {}),
            children: Vec::new(),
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

    pub fn autocomplete(mut self, autocomplete: &'static str) -> Self {
        self.autocomplete = autocomplete;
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

    pub fn aside(mut self, aside: impl IntoElement) -> Self {
        self.aside = Some(aside.into_any_element());
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl ParentElement for PasswordField {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PasswordField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            error,
            read_only,
            auto_focus,
            aside,
            on_value_change,
            children,
            ..
        } = self;

        let is_revealed = use_signal(window, cx, || false);
        let revealed = is_revealed();
        let has_error = error.is_some();
        let mount_input = move |event: FocusHandle| {
            if auto_focus {
                focus_node(event);
            }
        };
        Field::new()
            .look(Look::new().gap_0())
            .invalid(has_error)
            .child(
                div()
                    .look(
                        Look::new()
                            .mb_1p5()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(FieldLabel::new().child(label))
                    .children(aside),
            )
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(Look::new().pr_10())
                            .r#type(input_type_of(revealed))
                            .readonly(read_only)
                            .value(value)
                            .on_value_change(move |text: String| on_value_change.call(text))
                            .on_mounted(mount_input),
                    )
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .absolute()
                                    .top_1_2()
                                    .right_0p5()
                                    .translate_y(relative(-0.5)),
                            )
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(reveal_label_of(revealed))
                            .aria_pressed(revealed)
                            .on_click(move |_| is_revealed.toggle())
                            .child(
                                Swap::new()
                                    .swap_key(revealed.to_string())
                                    .content(move || reveal_glyph_of(revealed)),
                            ),
                    ),
            )
            .child(ErrorPresence::new().error(error))
            .children(children)
    }
}
