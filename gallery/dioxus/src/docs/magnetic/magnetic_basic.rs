use dioxus::prelude::*;

use crate::components::core::magnetic::Magnetic;
use crate::components::ui::button::{Button, ButtonVariant};

#[component]
pub fn MagneticBasic() -> Element {
    rsx! {
        Magnetic {
            Button { variant: ButtonVariant::Outline, "Request access" }
        }
    }
}
