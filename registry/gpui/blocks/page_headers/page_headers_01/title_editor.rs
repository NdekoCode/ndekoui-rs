use gpui::KeyDownEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;

fn trimmed_of(draft: &str) -> String {
    let trimmed = draft.trim();
    trimmed.to_string()
}

pub struct TitleEditor {
    key: Key,
    title: String,
    on_save: EventHandler<String>,
    on_cancel: EventHandler<()>,
}

component!(TitleEditor);
ndekoui_gpui::default_new!(TitleEditor);

#[allow(dead_code)]
impl TitleEditor {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            on_save: Callback::new(|_| {}),
            on_cancel: Callback::new(|_| {}),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(String) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }
}

impl RenderOnce for TitleEditor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title,
            on_save,
            on_cancel,
            ..
        } = self;

        let draft = use_signal(window, cx, || title);
        let field_id = use_id(window, cx);
        let focus_id = field_id.clone();
        use_effect(window, cx, move || {
            page::select_id(&focus_id.clone());
        });
        let trimmed = trimmed_of(&draft.read());
        let cannot_save = trimmed.is_empty();
        let save = {
            let draft = draft.clone();
            move |_: FormEvent| {
                prevent_default();
                let next = trimmed_of(&draft.peek());
                if next.is_empty() {
                    return;
                }
                on_save.call(next);
            }
        };
        let cancel_on_escape = {
            let on_cancel = on_cancel.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) != WebKey::Escape {
                    return;
                }
                prevent_default();
                on_cancel.call(());
            }
        };
        let label_for = field_id.clone();
        control::form(
            save,
            div()
                .look(
                    Look::new()
                        .flex()
                        .min_w_0()
                        .flex_1()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .transition(Moves::OPACITY, 150, Curve::Default)
                        .starting(|look| look.opacity(0.0)),
                )
                .child(
                    html::label()
                        .look(Look::new().sr_only())
                        .r#for(label_for)
                        .child("Project name"),
                )
                .child(
                    Input::new()
                        .look(
                            Look::new()
                                .min_w_48()
                                .flex_1()
                                .font_weight(FontWeight::SEMIBOLD),
                        )
                        .id(field_id)
                        .size(ControlSize::Lg)
                        .value(draft.to_string())
                        .on_value_change(move |text: String| draft.set(text))
                        .on_key_down(cancel_on_escape),
                )
                .child(
                    div()
                        .look(Look::new().flex().items_center().gap_2())
                        .child(
                            Button::new()
                                .r#type("submit")
                                .disabled(cannot_save)
                                .child("Save"),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .on_click(move |_| on_cancel.call(()))
                                .child("Cancel"),
                        ),
                ),
        )
    }
}
