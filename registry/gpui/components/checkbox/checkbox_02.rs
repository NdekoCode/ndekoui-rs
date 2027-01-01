use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

pub struct Checkbox02 {
    key: Key,
}

component!(Checkbox02);
ndekoui_gpui::default_new!(Checkbox02);

#[allow(dead_code)]
impl Checkbox02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_checked = use_signal(window, cx, || false);
        let is_indeterminate = use_signal(window, cx, || true);
        let id = use_id(window, cx);
        let checked = is_checked();
        let indeterminate = is_indeterminate();
        let change_checked = move |next_checked: bool| {
            is_indeterminate.set(false);
            is_checked.set(next_checked);
        };
        div()
            .look(Look::new().flex().items_center().gap_2())
            .child(
                Checkbox::new()
                    .id(id.clone())
                    .checked(checked)
                    .indeterminate(indeterminate)
                    .on_checked_change(change_checked),
            )
            .child(Label::new().r#for(id).child("Select all tasks"))
    }
}
