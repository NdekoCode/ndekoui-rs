use leptos::prelude::*;

use crate::components::ui::button::Button;

/// A primary pill that cannot be pressed yet.
#[component]
pub fn Button02() -> impl IntoView {
    view! { <Button disabled=true>"Save changes"</Button> }
}
