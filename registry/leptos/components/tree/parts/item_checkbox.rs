use leptos::prelude::*;
use ndekoui_leptos::tree::{CheckedState, TreeItemInstance};

use crate::components::ui::checkbox::Checkbox;

#[component]
pub fn ItemCheckbox(item: TreeItemInstance) -> impl IntoView {
    let state_item = item.clone();
    let state = Memo::new(move |_| state_item.checked_state());
    let is_checked = Signal::derive(move || state.get() == CheckedState::Checked);
    let is_partly_checked = Signal::derive(move || state.get() == CheckedState::Indeterminate);
    let name = item.name();
    let toggle = move |_: bool| item.toggle_checked_state();

    view! {
        <Checkbox
            checked=is_checked
            indeterminate=is_partly_checked
            on_checked_change=toggle
            class="mb-0.5"
            attr:aria-label=name
        />
    }
}
