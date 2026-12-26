use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonSize};

#[component]
pub fn Button03() -> impl IntoView {
    view! { <Button size=ButtonSize::Lg>"Get started"</Button> }
}
