//! `app/docs/spinning-text/spinning-text-basic.tsx` of ndekoui.

use crate::components::core::spinning_text::SpinningText;
use leptos::prelude::*;

#[component]
pub fn SpinningTextBasic() -> impl IntoView {
    view! {
    <SpinningText text="pre-order • pre-order • pre-order • " radius=5.0 font_size=1.2 class="text-foreground leading-none font-medium" />
        }
}
