use leptos::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::Button;

#[component]
pub fn Button17() -> impl IntoView {
    view! {
        <Button class="ps-1">
            <Avatar class="size-6" seed="Lena Moss" />
            "@lena.moss"
        </Button>
    }
}
