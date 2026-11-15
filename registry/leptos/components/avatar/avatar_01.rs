use leptos::prelude::*;

use crate::components::ui::avatar::Avatar;

/// A round avatar: a gradient drawn from the name, covered by the photo when
/// there is one.
#[component]
pub fn Avatar01() -> impl IntoView {
    view! { <Avatar seed="Kelly King" attr:role="img" attr:aria-label="Kelly King" /> }
}
