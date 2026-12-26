use leptos::prelude::*;

use crate::components::ui::button::Button;

#[component]
pub fn Button02() -> impl IntoView {
    view! { <Button disabled=true>"Save changes"</Button> }
}
