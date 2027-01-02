use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{PencilIcon, PlusIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::textarea::Textarea;

fn push_paragraph(paragraphs: &mut Vec<String>, lines: &[&str]) {
    let joined = lines.join("\n");
    let trimmed = joined.trim();
    if trimmed.is_empty() {
        return;
    }
    paragraphs.push(trimmed.to_string());
}

fn paragraphs_of(text: &str) -> Vec<String> {
    let mut paragraphs = Vec::new();
    let mut lines: Vec<&str> = Vec::new();
    for line in text.split('\n') {
        let is_blank = line.trim().is_empty();
        if is_blank {
            push_paragraph(&mut paragraphs, &lines);
            lines.clear();
            continue;
        }
        lines.push(line);
    }
    push_paragraph(&mut paragraphs, &lines);
    paragraphs
}

fn is_save_key(event: &KeyDownEvent) -> bool {
    let modifiers = event.keystroke.modifiers;
    let is_command = modifiers.platform || modifiers.control;
    let is_enter = html::key_of(&event) == WebKey::Enter;
    is_command && is_enter
}

fn focus_mounted(event: FocusHandle) {
    spawn(async move {
        control::focus(&event);
    });
}

pub struct DescriptionBlock {
    key: Key,
    paragraphs: Vec<String>,
    on_save: EventHandler<Vec<String>>,
}

component!(DescriptionBlock);

#[allow(dead_code)]
impl DescriptionBlock {
    #[track_caller]
    pub fn new(paragraphs: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            paragraphs,
            on_save: Callback::new(|_| {}),
        }
    }

    pub fn on_save(mut self, on_save: impl Fn(Vec<String>) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }
}

impl RenderOnce for DescriptionBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            paragraphs,
            on_save,
            ..
        } = self;

        let is_editing = use_signal(window, cx, || false);
        let draft = use_signal(window, cx, String::new);
        let is_empty = paragraphs.is_empty();
        let is_reading = !is_editing();
        let shows_text = is_reading && !is_empty;
        let shows_add = is_reading && is_empty;
        let joined = paragraphs.join("\n\n");
        let start_editing = {
            let draft = draft.clone();
            let is_editing = is_editing.clone();
            move |text: String| {
                draft.set(text);
                is_editing.set(true);
            }
        };
        let cancel = {
            let is_editing = is_editing.clone();
            move || is_editing.set(false)
        };
        let save = {
            let draft = draft.clone();
            let is_editing = is_editing.clone();
            move || {
                let saved = paragraphs_of(&draft.peek());
                on_save.call(saved);
                is_editing.set(false);
            }
        };
        let handle_key_down = {
            let cancel = cancel.clone();
            let save = save.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) == WebKey::Escape {
                    prevent_default();
                    stop_propagation();
                    cancel();
                    return;
                }
                if !is_save_key(&event) {
                    return;
                }
                prevent_default();
                save();
            }
        };
        let edit_text = joined.clone();
        let double_click_text = joined.clone();
        let add_text = joined;
        div()
            .look(Look::new())
            .role(Role::Region)
            .aria_label("Description")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Description"),
                    )
                    .when(shows_text, |parent| {
                        parent.child(
                            Button::new()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click({
                                    let start_editing = start_editing.clone();
                                    move |_| start_editing(edit_text.clone())
                                })
                                .child(PencilIcon::new())
                                .child("Edit"),
                        )
                    }),
            )
            .child(
                AnimatedSize::new()
                    .look(Look::new().mt_2())
                    .when(shows_text, |parent| {
                        parent.child(
                            html::tag()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_col()
                                        .gap_3()
                                        .text_sm()
                                        .line_height(relative(1.625)),
                                )
                                .on_double_click({
                                    let start_editing = start_editing.clone();
                                    move |_| start_editing(double_click_text.clone())
                                })
                                .children(paragraphs.iter().map(|paragraph| {
                                    div().id(paragraph.clone()).child(paragraph.clone())
                                })),
                        )
                    })
                    .when(shows_add, |parent| {
                        parent.child(
                            html::button()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .h_7()
                                        .cursor_pointer()
                                        .items_center()
                                        .gap_1()
                                        .rounded(theme().radius_md)
                                        .text_size(px(13.0))
                                        .hover(|look| look.text_color(theme().foreground))
                                        .focus_visible(|look| {
                                            look.ring(px(3.0), theme().ring.opacity(0.25))
                                        }),
                                )
                                .on_click(move |_| start_editing(add_text.clone()))
                                .child(PlusIcon::new().look(Look::new().size_3p5()))
                                .child("Add a description"),
                        )
                    })
                    .when(is_editing(), |parent| {
                        parent.child(
                            div()
                                .look(Look::new().flex().flex_col().gap_2())
                                .child(
                                    Textarea::new()
                                        .look(
                                            Look::new()
                                                .min_h(rems(7.0))
                                                .text_base()
                                                .line_height(relative(1.625))
                                                .md(|look| look.text_sm()),
                                        )
                                        .value(draft())
                                        .on_value_change(move |text: String| draft.set(text))
                                        .on_key_down(handle_key_down)
                                        .on_mounted(focus_mounted)
                                        .aria_label("Description")
                                        .placeholder("What needs to happen, and why"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new().flex().items_center().justify_end().gap_2(),
                                        )
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Sm)
                                                .on_click(move |_| cancel())
                                                .child("Cancel"),
                                        )
                                        .child(
                                            Button::new()
                                                .size(ButtonSize::Sm)
                                                .on_click(move |_| save())
                                                .child("Save"),
                                        ),
                                ),
                        )
                    }),
            )
    }
}
