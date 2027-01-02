use gpui::{ClickEvent, FocusHandle};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::ArrowLeftIcon;
use ndekoui_gpui::motion::{MorphOptions, Transition, use_morph};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::core::morphing_popover::{
    MorphingPopover, MorphingPopoverContent, MorphingPopoverTrigger,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};

const LABEL: &str = "popover-label";

const TRANSITION: Transition = Transition::spring(0.3, 0.05);

fn placeholder_style_of(note: &str) -> Look {
    if note.is_empty() {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.0)
}

pub struct MorphingPopoverTextarea {
    key: Key,
}

component!(MorphingPopoverTextarea);
ndekoui_gpui::default_new!(MorphingPopoverTextarea);

#[allow(dead_code)]
impl MorphingPopoverTextarea {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MorphingPopoverTextarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let note = use_signal(window, cx, String::new);
        let is_open = use_signal(window, cx, || false);
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::default());

        MorphingPopover::new()
            .transition(TRANSITION)
            .open(is_open())
            .on_open_change(move |open| is_open.set(open))
            .child(
                MorphingPopoverTrigger::new()
                    .look(trigger_look)
                    .child(TriggerLabel::new()),
            )
            .child(
                MorphingPopoverContent::new()
                    .look(Look::new().rounded(theme().radius_xl).p_0())
                    .child(NoteForm::new(note, is_open)),
            )
    }
}

struct TriggerLabel {
    key: Key,
}

component!(TriggerLabel);

impl TriggerLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TriggerLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let label = use_morph(window, cx, MorphOptions::source(LABEL));

        div().child("Add note").carried(label)
    }
}

struct NoteForm {
    key: Key,
    note: Signal<String>,
    is_open: Signal<bool>,
}

component!(NoteForm);

impl NoteForm {
    #[track_caller]
    pub fn new(note: Signal<String>, is_open: Signal<bool>) -> Self {
        Self {
            key: Key::here(),
            note,
            is_open,
        }
    }
}

impl RenderOnce for NoteForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { note, is_open, .. } = self;

        let placeholder = use_morph(window, cx, MorphOptions::layer(LABEL));
        let take_focus = |field: FocusHandle| control::focus(&field);
        let close_menu = move |_: ClickEvent| {
            let note = note;
            let is_open = is_open;
            note.set(String::new());
            is_open.set(false);
        };

        let write_note = move |event: FormEvent| {
            let note = note;
            note.set(event.value());
        };

        div()
            .look(Look::new().h(px(200.0)).w(px(364.0)))
            .child(control::form(
                move |_| prevent_default(),
                div()
                    .look(Look::new().flex().h_full().flex_col())
                    .child(
                        div()
                            .look(cn([
                                placeholder_style_of(&note.read()),
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .absolute()
                                    .top_3()
                                    .left_4()
                                    .text_size(px(13.0))
                                    .select_none(),
                            ]))
                            .child("Add note")
                            .carried(placeholder),
                    )
                    .child(
                        html::textarea()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .h_full()
                                    .w_full()
                                    .rounded(theme().radius_md)
                                    .bg(transparent_black())
                                    .px_4()
                                    .py_3()
                                    .text_base()
                                    .line_height(rems(1.5))
                                    .md(|look| look.text_size(px(13.0))),
                            )
                            .on_mounted(take_focus)
                            .aria_label("Note")
                            .on_input(write_note),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().justify_between().py_3().pr_4().pl_2())
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .on_click(close_menu)
                                    .aria_label("Close popover")
                                    .child(ArrowLeftIcon::new()),
                            )
                            .child(
                                Button::new()
                                    .r#type("submit")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .aria_label("Save note")
                                    .on_click(close_menu)
                                    .child("Save note"),
                            ),
                    ),
            ))
    }
}
