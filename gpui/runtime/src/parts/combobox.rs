//! What the parts of a combobox can read. The parts themselves are the ones of the registry.

pub use ndekoui_core::combobox::*;
pub use ndekoui_core::select::ItemLabel;

use crate::prelude::*;

/// The items that match the text. Provided by the combobox to its parts.
#[derive(Clone, Copy)]
pub struct ComboboxItems(pub CopyValue<Vec<ItemLabel>>);

pub fn use_combobox_items(window: &mut Window, cx: &mut App) -> CopyValue<Vec<ItemLabel>> {
    let ComboboxItems(filtered) = use_context(window, cx);
    filtered
}
