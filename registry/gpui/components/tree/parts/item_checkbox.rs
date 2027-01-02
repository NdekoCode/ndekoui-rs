use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::{CheckedState, TreeItemInstance};

use crate::components::ui::checkbox::Checkbox;

pub struct ItemCheckbox {
    key: Key,
    item: TreeItemInstance,
}

component!(ItemCheckbox);

#[allow(dead_code)]
impl ItemCheckbox {
    #[track_caller]
    pub fn new(item: TreeItemInstance) -> Self {
        Self {
            key: Key::here(),
            item,
        }
    }
}

impl RenderOnce for ItemCheckbox {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { item, .. } = self;

        let state = item.checked_state();
        let is_checked = state == CheckedState::Checked;
        let is_partly_checked = state == CheckedState::Indeterminate;
        let name = item.name();

        Checkbox::new()
            .look(Look::new().mb_0p5())
            .checked(is_checked)
            .indeterminate(is_partly_checked)
            .on_checked_change(move |_| item.toggle_checked_state())
            .aria_label(name)
    }
}
