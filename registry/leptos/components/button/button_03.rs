use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonSize};

/// The lg pill for the call to action of a page or a dialog.
#[component]
pub fn Button03() -> impl IntoView {
    view! { <Button size=ButtonSize::Lg>"Get started"</Button> }
}
