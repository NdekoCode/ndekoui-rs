use leptos::prelude::*;

use crate::components::ui::button::Button;

#[component]
pub fn Button01() -> impl IntoView {
    view! { <Button>"Create project"</Button> }
}
