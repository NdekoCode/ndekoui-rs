use std::rc::Rc;

use ndekoui_gpui::control::{Act, name_from_label};
use ndekoui_gpui::file_drop::{FileData, FileInput, use_window_file_drop};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::{ControlSize, control_recipe};
use crate::components::ui::field::{Field, FieldLabel};

const NO_FILE: &str = "No file chosen";

fn field_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .cursor_pointer()
        .overflow_hidden()
        .text_color(theme().muted_foreground)
        .p_0()
        .pr_2p5()
}

fn picker_look() -> Look {
    Look::new()
        .flex()
        .h_full()
        .flex_shrink_0()
        .items_center()
        .hairline_r()
        .border_color(theme().foreground.opacity(0.12))
        .dark(|look| look.border_color(theme().foreground.opacity(0.15)))
        .px_2p5()
        .mr_2p5()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().foreground)
}

struct FilePicker {
    key: Key,
}

component!(FilePicker);

impl FilePicker {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FilePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let file_drop = use_window_file_drop(window, cx, true);
        let chosen = use_signal(window, cx, || None::<String>);
        let open: Act = Rc::new(move |_, _| file_drop.open_picker());
        let label = name_from_label(window, cx, open);
        let label = label.unwrap_or_default();
        let shown = chosen().unwrap_or_else(|| NO_FILE.to_string());
        let looks = cn([
            control_recipe(),
            ControlSize::default().look(),
            field_look(),
        ]);
        html::button()
            .look(looks)
            .aria_label(format!("{label}, {shown}"))
            .on_click(move |_| file_drop.open_picker())
            .child(div().look(picker_look()).child("Choose File"))
            .child(div().look(Look::new().min_w_0().truncate()).child(shown))
            .child(
                FileInput::new(file_drop).on_change(move |files: Vec<FileData>| {
                    let first = files.first();
                    chosen.set(first.map(FileData::name));
                }),
            )
    }
}

pub struct Input30 {
    key: Key,
}

component!(Input30);
ndekoui_gpui::default_new!(Input30);

#[allow(dead_code)]
impl Input30 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input30 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Attachment"))
            .child(FilePicker::new())
    }
}
