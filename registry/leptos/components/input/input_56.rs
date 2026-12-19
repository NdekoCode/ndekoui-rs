use leptos::prelude::*;
use ndekoui_leptos::input_mask::use_mask_input;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const TIMESTAMP_MASK: &str = "99:99:99";

/// React's `{ placeholder: '-', showMaskOnHover: false }`: an empty slot
/// shows `-` while the field has the focus, and the mask never shows on
/// hover.
const TIMESTAMP_PLACEHOLDER: &str = "-";

/// A timestamp field under a mask: three pairs of digits split by colons,
/// in tabular figures.
#[component]
pub fn Input56() -> impl IntoView {
    let timestamp_ref = use_mask_input(TIMESTAMP_MASK, TIMESTAMP_PLACEHOLDER);
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Timestamp"</FieldLabel>
            <Input node_ref=timestamp_ref class="tabular-nums" attr:placeholder="00:00:00" />
        </Field>
    }
}
