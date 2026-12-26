use leptos::prelude::*;

use crate::components::ui::avatar::Avatar;

#[component]
pub fn Avatar04() -> impl IntoView {
    view! {
        <Avatar class="rounded-md" seed="Kelly King" attr:role="img" attr:aria-label="Kelly King" />
    }
}
