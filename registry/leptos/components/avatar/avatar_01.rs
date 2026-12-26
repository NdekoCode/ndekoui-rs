use leptos::prelude::*;

use crate::components::ui::avatar::Avatar;

#[component]
pub fn Avatar01() -> impl IntoView {
    view! { <Avatar seed="Kelly King" attr:role="img" attr:aria-label="Kelly King" /> }
}
