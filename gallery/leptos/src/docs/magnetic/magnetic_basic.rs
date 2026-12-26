use leptos::prelude::*;

use crate::components::core::magnetic::Magnetic;
use crate::components::ui::button::{Button, ButtonVariant};

#[component]
pub fn MagneticBasic() -> impl IntoView {
    view! {
        <Magnetic>
            <Button variant=ButtonVariant::Outline>"Request access"</Button>
        </Magnetic>
    }
}
